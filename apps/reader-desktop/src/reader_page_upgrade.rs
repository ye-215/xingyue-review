//! 分页缩略占位帧的异步原图升级（XY-PLAN-025 §7.2）。
//!
//! UI 线程先把位图窗口里的 0.5× 缩略页作为占位显示；随后由单次 Slint 定时器在下一事件循环
//! 轮次调用渲染桥升级原图并回填，避免阻塞当前帧。旧定时器在重绘时被替换/停止，回调只持有
//! `Weak` 并校验路由、章节、页码与分页模式，过期结果直接丢弃。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, TimerMode};
use xy_reader_model::PageTurnMode;
use xy_reader_render::RenderTheme;

use crate::app_state::AppState;
use crate::navigation::Route;
use crate::ReaderSliceWindow;

pub(crate) fn schedule_page_upgrade(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    title: String,
    page: usize,
    dpr: f32,
    theme: RenderTheme,
) {
    let state_weak = Rc::downgrade(state);
    let window_weak = window.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        TimerMode::SingleShot,
        Duration::from_millis(0),
        move || {
            let (Some(state), Some(window)) = (state_weak.upgrade(), window_weak.upgrade())
            else {
                return;
            };
            {
                let borrowed = state.borrow();
                if borrowed.routes.current() != Route::Reader || borrowed.reader_scroll_active {
                    return;
                }
                if borrowed.host.settings().current().page_turn_mode == PageTurnMode::Scroll {
                    return;
                }
                let snapshot = borrowed.host.reader().snapshot();
                if snapshot.chapter_title.as_deref() != Some(title.as_str())
                    || snapshot.page != page
                {
                    return;
                }
            }
            let rendered = {
                let mut borrowed = state.borrow_mut();
                borrowed
                    .reader_page_renderer
                    .upgrade_page(&title, page, dpr, &theme)
            };
            match rendered {
                Ok(Some(frame)) => {
                    crate::bindings::reader::apply_rendered_frame(&window, Some(frame));
                }
                Ok(None) => {}
                Err(error) => eprintln!("[reader] 页面原图升级失败：{error}"),
            }
        },
    );
    state.borrow_mut().reader_page_upgrade_timer = Some(timer);
}
