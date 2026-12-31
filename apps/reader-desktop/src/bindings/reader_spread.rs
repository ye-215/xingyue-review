//! 双页视图壳层投影：单/双页判定、左右页帧投影、页码/进度 chrome 与选区投影清理。

use slint::ComponentHandle;

use crate::ui_model::WindowUiExt;
use crate::{ReaderCharCell, ReaderSettings, ReaderSliceWindow, ReaderState};

/// 当前设置 + 窗口逻辑宽下是否实际双页显示（滚动/窄宽自动回退单页，不改保存偏好）。
pub(crate) fn spread_active_for(settings: &ReaderSettings, window: &ReaderSliceWindow) -> bool {
    let (window_width, _) = crate::shell::logical_window_size(window);
    crate::layout::reader_double_active(window_width, settings.view_mode, settings.page_turn_mode)
}

fn slint_image_for(page: &crate::reader_render::RenderedPage) -> slint::Image {
    let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        &page.rgba,
        page.width,
        page.height,
    );
    slint::Image::from_rgba8(buffer)
}

/// 投影单侧页图：左页/单页与右页分属不同属性；None 时清空该侧。
/// 逐字几何仅在选区激活时由 Binder 投影（XY-IMPL-089），常规翻页/滚动不再重建字符模型。
pub(crate) fn apply_rendered_frame_side(
    window: &ReaderSliceWindow,
    rendered: Option<crate::reader_render::RenderedPage>,
    right: bool,
) {
    match rendered {
        Some(page) => {
            let image = slint_image_for(&page);
            if right {
                let ui = window.global::<crate::ReaderUi>();
                ui.set_reader_page_image_right(image);
            } else {
                window.set_reader_page_image(image);
            }
        }
        None => {
            if right {
                let ui = window.global::<crate::ReaderUi>();
                ui.set_reader_page_image_right(slint::Image::default());
            } else {
                window.set_reader_page_image(slint::Image::default());
            }
        }
    }
}

pub(crate) fn apply_rendered_frame(
    window: &ReaderSliceWindow,
    rendered: Option<crate::reader_render::RenderedPage>,
) {
    apply_rendered_frame_side(window, rendered, false);
}

pub(crate) fn clear_selection_projection(window: &ReaderSliceWindow) {
    window.set_reader_selection_active(false);
    window.set_reader_cells(slint::ModelRc::new(slint::VecModel::from(Vec::<
        ReaderCharCell,
    >::new())));
    window
        .global::<crate::ReaderUi>()
        .set_reader_cells_right(slint::ModelRc::new(slint::VecModel::from(Vec::<
            ReaderCharCell,
        >::new())));
    window
        .global::<crate::ReaderUi>()
        .set_reader_selection_side(0);
    window.set_reader_selection_start(0);
    window.set_reader_selection_end(0);
    window.set_reader_selection_text("".into());
    window.set_reader_selection_rect_x(0.0);
    window.set_reader_selection_rect_y(0.0);
    window.set_reader_selection_rect_w(0.0);
    window.set_reader_selection_rect_h(0.0);
}

pub(crate) fn project_paged_chrome(
    window: &ReaderSliceWindow,
    snapshot: &ReaderState,
    spread: bool,
) {
    let count = snapshot.page_count;
    if count == 0 {
        window
            .global::<crate::ReaderUi>()
            .set_reader_page_label("准备中".into());
        return;
    }
    if spread {
        let left = snapshot.page - snapshot.page % 2;
        let right = (left + 1).min(count - 1);
        let label = if left == right {
            format!("第 {} / {} 页", left + 1, count)
        } else {
            format!("第 {}–{} / {} 页", left + 1, right + 1, count)
        };
        let ratio = (right + 1) as f32 / count as f32;
        window
            .global::<crate::ReaderUi>()
            .set_reader_page_label(label.clone().into());
        window.set_reader_progress_text(format!("{label} · {:.1}%", ratio * 100.0).into());
        window.set_status_text(format!("{label} · 字符偏移 {}", snapshot.offset).into());
        window.set_reader_progress_ratio(ratio);
        window.set_can_prev_page(snapshot.can_previous_page || left > 0);
        window.set_can_next_page(snapshot.can_next_chapter || right + 1 < count);
    } else {
        window
            .global::<crate::ReaderUi>()
            .set_reader_page_label(format!("第 {} / {} 页", snapshot.page + 1, count).into());
    }
}
