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
}
