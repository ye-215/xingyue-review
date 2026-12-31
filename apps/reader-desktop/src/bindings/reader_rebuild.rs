//! 分页阅读页重建：单页与双页两种路径从渲染缓存取帧、投影左右页几何与占位升级调度。

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;

use crate::*;

use super::reader_spread::{
    apply_rendered_frame_side, clear_selection_projection, project_paged_chrome, spread_active_for,
};

pub(crate) fn render_theme_for(
    theme: xy_reader_model::ReadingTheme,
) -> xy_reader_render::RenderTheme {
    match theme {
        xy_reader_model::ReadingTheme::Paper => xy_reader_render::RenderTheme::paper(),
        xy_reader_model::ReadingTheme::EyeCare => xy_reader_render::RenderTheme::sepia(),
        xy_reader_model::ReadingTheme::Dark => xy_reader_render::RenderTheme::dark(),
        xy_reader_model::ReadingTheme::Bean => xy_reader_render::RenderTheme::bean(),
    }
}

/// 从后端当前页 `PageScene` 取页图与选区几何；前端不再估算字宽或重排正文。
pub(crate) fn rebuild_reader_page(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    snapshot: &ReaderState,
    settings: &ReaderSettings,
) {
    // 取消上一页尚未触发的缩略占位升级与滚动合帧，避免旧主题/旧页覆盖新帧。
    state.borrow_mut().reader_page_upgrade_timer = None;
    super::reader::cancel_scroll_render(state);
    let title = snapshot.chapter_title.clone().unwrap_or_default();
    let page = snapshot.page;
    let page_count = snapshot.page_count;
    let spread = spread_active_for(settings, window);
    let left_page = if spread { page - page % 2 } else { page };
    let right_page = if spread {
        let right = left_page.saturating_add(1);
        (right < page_count).then_some(right)
    } else {
        None
    };
    let dpr = window.window().scale_factor().max(0.1) as f32;
    let theme = render_theme_for(settings.reading_theme);
    let result = {
        let mut borrowed = state.borrow_mut();
        let book_scope = borrowed
            .host
            .reader()
            .book()
            .map(|book| format!("{}\u{1f}{}", book.source_key, book.book_url))
            .unwrap_or_default();
        borrowed
            .reader_page_renderer
            .prepare_book_scope(&book_scope);
        borrowed.reader_page_renderer.sync_geometry(
            &book_scope,
            snapshot.chapter_index,
            false,
            &title,
        );
        if spread {
            borrowed
                .reader_page_renderer
                .render_spread_with_placeholder(&title, left_page, right_page, dpr, &theme)
        } else {
            borrowed
                .reader_page_renderer
                .render_page_with_placeholder(&title, page, dpr, &theme)
                .map(|left| (left, None))
        }
    };
    let (mut left, mut right) = match result {
        Ok((left, right)) => (left, right),
        Err(error) => {
            crate::log_warn!("[reader] 页图渲染失败：{error}");
            (None, None)
        }
    };
    let placeholder_pending = left.as_ref().is_some_and(|page| page.placeholder)
        || right.as_ref().is_some_and(|page| page.placeholder);
    {
        let mut borrowed = state.borrow_mut();
        // move 几何到 Binder 会话状态，避免逐页深拷贝整页字符几何。
        borrowed.reader_page_geometry = left
            .as_mut()
            .map(|page| std::mem::take(&mut page.geometry))
            .unwrap_or_default();
        borrowed.reader_page_geometry_right = right
            .as_mut()
            .map(|page| std::mem::take(&mut page.geometry))
            .unwrap_or_default();
        borrowed.reader_selection = None;
        borrowed.reader_selection_anchor = 0;
        borrowed.reader_selection_side = 0;
    }
    apply_rendered_frame_side(window, left, false);
    apply_rendered_frame_side(window, right, true);
    project_paged_chrome(window, snapshot, spread);
    clear_selection_projection(window);
    if placeholder_pending {
        if spread {
            crate::reader_page_upgrade::schedule_spread_upgrade(
                state, window, title, left_page, right_page, dpr, theme,
            );
        } else {
            crate::reader_page_upgrade::schedule_page_upgrade(
                state, window, title, page, dpr, theme,
            );
        }
    }
}
