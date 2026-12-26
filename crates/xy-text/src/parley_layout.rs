//! 基于 Parley 断行的新排版主链路（XY-PLAN-015 Phase 3/4）。
//!
//! 本文件保留引擎入口、缓存键与整形桥接；块叠放、章首标题块与 P1–P8 分页在
//! `parley_pages`/`parley_title`/`parley_scene`。正文由 Parley 负责整形、断行、
//! 缩进、对齐，薄规则（成对标点不拆、标点挤压）在 `parley_line` 通过 Parley
//! 公开能力实现；旧引擎仍为默认，本引擎通过 [`ParleyLayoutEngine`] 显式启用。

use crate::fonts::{build_engine_fonts, FontFingerprint, FontStack};
use crate::parley_contract::{ScriptIdentity, PARLEY_PIPELINE_VERSION};
use crate::parley_line::{shape_paragraph, LineRole, ShapedParagraph};
use crate::{ChapterDoc, LayoutError, LayoutOptions, LayoutResult, RichText};
use parley::{FontContext, LayoutContext};

/// 基于 Parley 的排版引擎：一次构造绑定不可变字体栈（选中字体 + 系统默认）。
pub struct ParleyLayoutEngine {
    stack: FontStack,
    font_cx: FontContext,
    layout_cx: LayoutContext<[u8; 4]>,
    families: Vec<String>,
}

impl ParleyLayoutEngine {
    pub fn new(stack: FontStack) -> Result<Self, LayoutError> {
        if stack.primary().bytes.is_empty() {
            return Err(LayoutError::EmptyFont);
        }
        let (font_cx, families) = build_engine_fonts(&stack);
        Ok(Self {
            stack,
            font_cx,
            layout_cx: LayoutContext::new(),
            families,
        })
    }

    pub fn font_stack(&self) -> &FontStack {
        &self.stack
    }

    /// 校验选项并排版（不注入目录标题；文档首块 Heading 仍按章首标题处理）。
    pub fn try_layout(
        &mut self,
        doc: &ChapterDoc,
        opts: &LayoutOptions,
    ) -> Result<LayoutResult, LayoutError> {
        opts.validate()?;
        self.layout_inner(doc, opts, None)
    }

    /// 带目录标题排版：空标题兜底“未命名章节”；首块同文去重，否则生成非锚点合成标题。
    pub fn try_layout_with_title(
        &mut self,
        doc: &ChapterDoc,
        opts: &LayoutOptions,
        chapter_title: &str,
    ) -> Result<LayoutResult, LayoutError> {
        opts.validate()?;
        self.layout_inner(doc, opts, Some(chapter_title))
    }

    /// 计算布局缓存键：文本摘要 + 全部排版参数 + 实际字体/回退链指纹 + 繁简/OCC 版本。
    pub fn cache_key_sha256(
        &self,
        text: &str,
        opts: &LayoutOptions,
        script: &ScriptIdentity,
    ) -> Result<String, LayoutError> {
        crate::layout_cache::layout_cache_key_sha256(
            text,
            opts,
            &self.stack.fingerprint_sha256(),
            script,
            PARLEY_PIPELINE_VERSION,
        )
    }

    fn layout_inner(
        &mut self,
        doc: &ChapterDoc,
        opts: &LayoutOptions,
        chapter_title: Option<&str>,
    ) -> Result<LayoutResult, LayoutError> {
        crate::parley_pages::layout_document(self, doc, opts, chapter_title)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn shape_rich(
        &mut self,
        rich: &RichText,
        font_size: f32,
        weight: f32,
        role: LineRole,
        opts: &LayoutOptions,
        width: f32,
    ) -> Result<ShapedParagraph, LayoutError> {
        let text = rich.text();
        shape_paragraph(
            &mut self.font_cx,
            &mut self.layout_cx,
            &self.stack,
            &self.families,
            &text,
            font_size,
            weight,
            role,
            opts,
            width,
        )
    }
}

#[allow(dead_code)]
fn _assert_fingerprint_type(_: &FontFingerprint) {}
