//! 双页视图分页位图窗口渲染：左右两页共用一次窗口切换与 generation。

use xy_reader_render::RenderTheme;

use super::{ReaderPageRenderer, RenderedPage};

impl ReaderPageRenderer {
    /// 双页视图入口：同一跨页左右两页作为一个当前窗口渲染（左页必有，右页可空）。
    pub(crate) fn render_spread_with_placeholder(
        &mut self,
        expected_chapter_title: &str,
        left_page: usize,
        right_page: Option<usize>,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<(Option<RenderedPage>, Option<RenderedPage>), String> {
        let Some(left) = self.prepare_page_scene(expected_chapter_title, left_page, dpr, theme)?
        else {
            return Ok((None, None));
        };
        let right = match right_page {
            Some(page) => self.prepare_page_scene(expected_chapter_title, page, dpr, theme)?,
            None => None,
        };
        let generation = match &right {
            Some(right) => self.bitmap.set_window_pair(left.key, Some(right.key)),
            None => self.bitmap.set_window(left.key),
        };
        let left_frame =
            self.finish_prepared_page(expected_chapter_title, left, theme, generation, true)?;
        let right_frame = match right {
            Some(right) => {
                self.finish_prepared_page(expected_chapter_title, right, theme, generation, true)?
            }
            None => None,
        };
        Ok((left_frame, right_frame))
    }

    /// 双页视图缩略占位升级：同一 generation 下将左右两页升级为原图；过期结果丢弃。
    pub(crate) fn upgrade_spread_page(
        &mut self,
        expected_chapter_title: &str,
        left_page: usize,
        right_page: Option<usize>,
        dpr: f32,
        theme: &RenderTheme,
    ) -> Result<(Option<RenderedPage>, Option<RenderedPage>), String> {
        let Some(left) = self.prepare_page_scene(expected_chapter_title, left_page, dpr, theme)?
        else {
            return Ok((None, None));
        };
        let right = match right_page {
            Some(page) => self.prepare_page_scene(expected_chapter_title, page, dpr, theme)?,
            None => None,
        };
        let generation = match &right {
            Some(right) => self.bitmap.set_window_pair(left.key, Some(right.key)),
            None => self.bitmap.set_window(left.key),
        };
        let left_frame =
            self.finish_prepared_page(expected_chapter_title, left, theme, generation, false)?;
        let right_frame = match right {
            Some(right) => {
                self.finish_prepared_page(expected_chapter_title, right, theme, generation, false)?
            }
            None => None,
        };
        Ok((left_frame, right_frame))
    }
}
