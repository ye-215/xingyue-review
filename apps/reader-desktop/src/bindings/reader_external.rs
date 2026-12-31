use crate::*;
use std::cell::RefCell;
use std::rc::Rc;
use slint::ComponentHandle;

/// 把当前章节网页链接交给系统默认浏览器，并把结果写入阅读页轻提示。
pub(crate) fn wire_open_in_browser(
    window: &ReaderSliceWindow,
    state: &Rc<RefCell<AppState>>,
) {
    let state = state.clone();
    let ui_weak = window.as_weak();
    window
        .global::<crate::ReaderUi>()
        .on_open_reader_in_browser(move || {
            let Some(window) = ui_weak.upgrade() else {
                return;
            };
            let url = state
                .borrow()
                .host
                .reader()
                .chapter()
                .map(|chapter| chapter.url.clone())
                .unwrap_or_default();
            if !crate::composition::is_web_url(&url) {
                window.set_reader_toast("当前章节没有可用的网页链接".into());
            } else if crate::composition::open_external_url(&url) {
                window.set_reader_toast("已请求系统浏览器打开当前章节".into());
            } else {
                window.set_reader_toast("无法打开浏览器，请检查系统默认浏览器设置".into());
            }
        });
}

/// 当前章正文字符数，用于页脚“本章 N 字”。
pub(crate) fn current_word_count(state: &Rc<RefCell<AppState>>) -> i32 {
    state
        .borrow()
        .host
        .reader()
        .content()
        .map(|content| content.text.chars().count())
        .unwrap_or(0)
        .min(i32::MAX as usize) as i32
}
