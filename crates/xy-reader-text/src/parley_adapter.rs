//! `TextChapterLayout` 的 Parley 主链路接入（XY-PLAN-015 Phase 3）。
//!
//! 字体注册表在平台层；text crate 通过 [`FontStackProvider`] 只接收受限 `FontStack`
//! （选中字体 + 系统默认字体），不反向依赖 `xy-reader-platform`。Phase 8 起本模块
//! 是 `TextChapterLayout` 唯一排版路径，旧兼容引擎构造器已删除。

use std::sync::{Arc, Mutex};

use crate::{
    Anchor, Block, ChapterDoc, ContinuousLayout, FontStack, LayoutOptions, LayoutResult,
    ParleyLayoutEngine, RichText, ScriptIdentity,
};
use xy_reader_model::{
    ChapterImageRef, ChapterLayout, LayoutSpec, PageSpan, ReadingError, ScriptMode,
    FONT_FAMILY_SOURCE_HAN_SERIF_CN, FONT_FAMILY_SYSTEM_DEFAULT, LEGACY_FONT_FAMILY_DEFAULT,
    LEGACY_FONT_FAMILY_SERIF,
};

/// 逻辑字体 ID → 受限字体栈的解析端口（由平台字体注册表实现）。
pub trait FontStackProvider: Send + Sync {
    fn font_stack_for(&self, logical_id: &str) -> Result<FontStack, String>;
}

/// 固定字体栈提供器（单字体场景/测试用）：只接受与主字体一致的逻辑 ID。
pub struct FixedFontStackProvider(pub FontStack);

impl FontStackProvider for FixedFontStackProvider {
    fn font_stack_for(&self, logical_id: &str) -> Result<FontStack, String> {
        let normalized = normalize_logical_font_id(logical_id)?;
        if normalized == self.0.primary().logical_id {
            Ok(self.0.clone())
        } else {
            Err(format!(
                "固定字体栈不匹配：请求 {normalized}，当前 {}",
                self.0.primary().logical_id
            ))
        }
    }
}

fn normalize_logical_font_id(raw: &str) -> Result<String, String> {
    let id = raw.trim().to_ascii_lowercase();
    match id.as_str() {
        "" => Err("字体逻辑 ID 不能为空".to_string()),
        FONT_FAMILY_SYSTEM_DEFAULT | LEGACY_FONT_FAMILY_DEFAULT => {
            Ok(FONT_FAMILY_SYSTEM_DEFAULT.to_string())
        }
        FONT_FAMILY_SOURCE_HAN_SERIF_CN | LEGACY_FONT_FAMILY_SERIF => {
            Ok(FONT_FAMILY_SOURCE_HAN_SERIF_CN.to_string())
        }
        other if other.starts_with("builtin:") || other.starts_with("imported:") => {
            Ok(other.to_string())
        }
        _ => Err(format!("未知字体逻辑 ID：{id}")),
    }
}

struct CachedEngine {
    fingerprint: String,
    engine: ParleyLayoutEngine,
}

/// 一次 Parley 章节排版的完整输出（进度映射 + 页面场景 + 字体/繁简身份）。
pub(super) struct ParleyChapterOutput {
    pub chapter: ChapterLayout,
    pub scene: Arc<LayoutResult>,
    /// 与分页结果同一次整形规则产出的整章连续布局（滚动模式）。
    pub continuous: ContinuousLayout,
    pub line_starts: Arc<Vec<usize>>,
    pub chapter_text: Arc<str>,
    pub stack: FontStack,
    pub script_fingerprint: u64,
}

fn hash_script_identity(identity: &ScriptIdentity) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in identity
        .mode
        .bytes()
        .chain([u8::from(identity.convert), 0])
        .chain(identity.opencc_version.bytes())
    {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash
}

pub struct ParleyChapterAdapter {
    options: Mutex<LayoutOptions>,
    provider: Arc<dyn FontStackProvider>,
    opencc_version: String,
    engine: Mutex<Option<CachedEngine>>,
}

impl ParleyChapterAdapter {
    pub fn new(
        options: LayoutOptions,
        provider: Arc<dyn FontStackProvider>,
        opencc_version: impl Into<String>,
    ) -> Self {
        Self {
            options: Mutex::new(options),
            provider,
            opencc_version: opencc_version.into(),
            engine: Mutex::new(None),
        }
    }

    pub fn options(&self) -> Result<LayoutOptions, ReadingError> {
        self.options
            .lock()
            .map(|options| options.clone())
            .map_err(|_| ReadingError::LayoutFailed("layout options lock poisoned".into()))
    }

    pub fn update_viewport(&self, width: f32, height: f32) -> Result<(), ReadingError> {
        let mut options = self
            .options
            .lock()
            .map_err(|_| ReadingError::LayoutFailed("layout options lock poisoned".into()))?;
        options.viewport = (width.max(1.0), height.max(1.0));
        Ok(())
    }

    fn effective_options(&self, spec: &LayoutSpec) -> Result<LayoutOptions, ReadingError> {
        let mut options = self.options()?;
        options.font_family =
            normalize_logical_font_id(&spec.font_family).map_err(ReadingError::LayoutFailed)?;
        options.font_size_px = spec.font_size_px;
        options.line_height = spec.line_height;
        options.paragraph_spacing_em = spec.paragraph_spacing_em;
        options.first_line_indent_em = spec.first_line_indent_em;
        options.letter_spacing_em = spec.letter_spacing_em;
        options.heading_gap_em = spec.heading_gap_em;
        Ok(options)
    }

    fn script_identity(&self, spec: &LayoutSpec) -> ScriptIdentity {
        let mode = match spec.script_mode {
            ScriptMode::Simplified => "simplified",
            ScriptMode::Traditional => "traditional",
        };
        ScriptIdentity {
            mode: mode.to_string(),
            convert: spec.script_convert,
            opencc_version: self.opencc_version.clone(),
        }
    }

    pub fn layout_chapter(
        &self,
        chapter_title: &str,
        text: &str,
        requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<ChapterLayout, ReadingError> {
        Ok(self
            .layout_chapter_with_scene(chapter_title, text, &[], requested_offset, spec)?
            .chapter)
    }

    /// 排版并返回章节进度映射、完整页场景与所用字体栈（Phase 5 渲染桥）。
    pub(super) fn layout_chapter_with_scene(
        &self,
        chapter_title: &str,
        text: &str,
        images: &[ChapterImageRef],
        _requested_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<ParleyChapterOutput, ReadingError> {
        let options = self.effective_options(spec)?;
        let stack = self
            .provider
            .font_stack_for(&options.font_family)
            .map_err(ReadingError::LayoutFailed)?;
        let fingerprint = stack.fingerprint_sha256();
        let (doc, line_starts) = crate::parley_images::build_doc_with_images(text, images);
        let (result, continuous) = self.layout_with_stack(
            stack.clone(),
            fingerprint,
            &doc,
            &options,
            spec,
            chapter_title,
        )?;
        let chapter = map_result_to_chapter(&result, text, &line_starts);
        let script_fingerprint = hash_script_identity(&self.script_identity(spec));
        Ok(ParleyChapterOutput {
            chapter,
            scene: Arc::new(result),
            continuous,
            line_starts: Arc::new(line_starts),
            chapter_text: Arc::from(text),
            stack,
            script_fingerprint,
        })
    }

    fn layout_with_stack(
        &self,
        stack: FontStack,
        fingerprint: String,
        doc: &ChapterDoc,
        options: &LayoutOptions,
        spec: &LayoutSpec,
        chapter_title: &str,
    ) -> Result<(LayoutResult, ContinuousLayout), ReadingError> {
        let mut guard = self
            .engine
            .lock()
            .map_err(|_| ReadingError::LayoutFailed("parley layout engine lock poisoned".into()))?;
        let needs_new = guard
            .as_ref()
            .is_none_or(|cached| cached.fingerprint != fingerprint);
        if needs_new {
            let engine = ParleyLayoutEngine::new(stack)
                .map_err(|error| ReadingError::LayoutFailed(error.to_string()))?;
            // 缓存键覆盖目录标题、正文、全部排版参数、实际字体/回退链指纹与繁简/OpenCC 版本。
            let cache_text = format!("{chapter_title}\0{}", doc_plain_text(doc));
            let _cache_key = engine
                .cache_key_sha256(&cache_text, options, &self.script_identity(spec))
                .map_err(|error| ReadingError::LayoutFailed(error.to_string()))?;
            *guard = Some(CachedEngine {
                fingerprint,
                engine,
            });
        }
        let engine = &mut guard.as_mut().expect("cached engine inserted").engine;
        let paged = engine
            .try_layout_with_title(doc, options, chapter_title)
            .map_err(|error| ReadingError::LayoutFailed(error.to_string()))?;
        // 滚动模式与分页共用同一引擎/整形规则；连续布局不按视口高度切页。
        let continuous = engine
            .try_layout_continuous_with_title(doc, options, chapter_title)
            .map_err(|error| ReadingError::LayoutFailed(error.to_string()))?;
        Ok((paged, continuous))
    }
}

fn doc_plain_text(doc: &ChapterDoc) -> String {
    doc.blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph(rich) => rich.text(),
            Block::Image {
                id,
                width_ratio,
                height_over_width,
            } => {
                format!("IMG:{id}:{width_ratio}:{height_over_width}")
            }
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[allow(dead_code)]
fn build_doc(text: &str) -> (ChapterDoc, Vec<usize>) {
    let mut blocks = Vec::new();
    let mut line_starts = Vec::new();
    let mut offset = 0usize;
    for line in text.lines() {
        line_starts.push(offset);
        offset += line.chars().count() + 1;
        blocks.push(Block::Paragraph(RichText::plain(line)));
    }
    (ChapterDoc { blocks }, line_starts)
}

fn anchor_to_text_offset(anchor: Anchor, line_starts: &[usize], char_count: usize) -> usize {
    let line_start = line_starts
        .get(anchor.block_idx)
        .copied()
        .unwrap_or(char_count);
    (line_start + anchor.char_offset).min(char_count)
}

fn map_result_to_chapter(
    layout: &LayoutResult,
    text: &str,
    line_starts: &[usize],
) -> ChapterLayout {
    let char_count = text.chars().count();
    if layout.pages.is_empty() {
        return ChapterLayout {
            pages: vec![PageSpan {
                page_index: 0,
                start_offset: 0,
                end_offset: char_count as i64,
            }],
            char_count,
        };
    }
    let mut page_starts: Vec<usize> = layout
        .pages
        .iter()
        .map(|page| anchor_to_text_offset(page.first, line_starts, char_count))
        .collect();
    if let Some(first) = page_starts.first_mut() {
        *first = 0;
    }
    for index in 1..page_starts.len() {
        if page_starts[index] < page_starts[index - 1] {
            page_starts[index] = page_starts[index - 1];
        }
    }
    let pages = (0..page_starts.len())
        .map(|index| {
            let start = page_starts[index];
            let end = page_starts
                .get(index + 1)
                .copied()
                .unwrap_or(char_count)
                .max(start)
                .min(char_count);
            PageSpan {
                page_index: index,
                start_offset: start as i64,
                end_offset: end as i64,
            }
        })
        .collect();
    ChapterLayout { pages, char_count }
}

#[allow(dead_code)]
fn _assert_object_safe(_: Arc<dyn FontStackProvider>) {}
