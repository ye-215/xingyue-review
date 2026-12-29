use crate::library::ChapterImageRef;
use crate::reader::{ChapterLayout, LayoutSpec};
use crate::ReadingError;

pub trait ChapterLayoutPort: Send + Sync {
    /// 平台视口尺寸变化时更新排版输入；未实现该能力的平台保持默认视口。
    fn update_viewport(&self, _width: f32, _height: f32) -> Result<(), ReadingError> {
        Ok(())
    }

    fn layout_chapter(
        &self,
        title: &str,
        text: &str,
        start_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<ChapterLayout, ReadingError>;

    /// 带章节图片引用的排版（CHAIN-05）；默认实现忽略图片，保持旧适配器兼容。
    fn layout_chapter_with_images(
        &self,
        title: &str,
        text: &str,
        images: &[ChapterImageRef],
        start_offset: i64,
        spec: &LayoutSpec,
    ) -> Result<ChapterLayout, ReadingError> {
        let _ = images;
        self.layout_chapter(title, text, start_offset, spec)
    }
}
