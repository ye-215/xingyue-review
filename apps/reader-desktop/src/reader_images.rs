//! CHAIN-05 阅读页内嵌图片异步接线：按章节启动后台下载/解码、切章取消、结果回填并重绘当前页/滚动视口。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use xy_reader_app::{ImageAssetPort, ImageAssetRequest, SourceCancel};
use xy_reader_render::RgbaImageAsset;

use crate::app_state::AppState;
use crate::ReaderSliceWindow;

fn unique_errors(existing: &mut Vec<String>, message: String) {
    if !existing.iter().any(|item| item == &message) && existing.len() < 8 {
        existing.push(message);
    }
}

/// 当前章节的图片加载只在章节变化时启动；重复刷新/翻页不重复请求。
pub(crate) fn ensure_reader_images(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    let _ = window;
    let (chapter_id, resources) = {
        let borrowed = state.borrow();
        let reader = borrowed.host.reader();
        let Some(chapter_id) = reader.chapter().map(|chapter| chapter.id.clone()) else {
            return;
        };
        let resources = reader
            .content()
            .map(|content| content.resources.clone())
            .unwrap_or_default();
        (chapter_id, resources)
    };
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.reader_image_chapter.as_deref() == Some(chapter_id.as_str()) {
            return;
        }
        borrowed.reader_image_cancel.cancel();
        borrowed.reader_image_cancel = SourceCancel::new();
        borrowed.reader_image_generation = borrowed.reader_image_generation.wrapping_add(1);
        borrowed.reader_image_chapter = Some(chapter_id.clone());
        borrowed.reader_images.clear();
        borrowed.reader_image_errors.clear();
        borrowed
            .reader_page_renderer
            .set_image_assets(Default::default());
        if resources.is_empty() {
            return;
        }
    }
    let generation = state.borrow().reader_image_generation;
    let cancel = state.borrow().reader_image_cancel.clone();
    let port = state.borrow().image_assets.clone();
    let requests: Vec<(String, ImageAssetRequest)> = resources
        .into_iter()
        .map(|image| {
            (
                image.id,
                ImageAssetRequest {
                    url: image.url,
                    referer: image.referer,
                    headers: image.headers,
                    decode_kind: image.decode_kind,
                },
            )
        })
        .collect();
    for (image_id, request) in requests {
        let port: Arc<dyn ImageAssetPort> = port.clone();
        let cancel = cancel.clone();
        let chapter_key = chapter_id.clone();
        let spawned = state.borrow().tasks.spawn(
            move || port.load_image(&request, &cancel),
            move |result, state, window| {
                apply_image_result(state, window, generation, &chapter_key, &image_id, result);
            },
        );
        if !spawned {
            let mut borrowed = state.borrow_mut();
            if borrowed.reader_image_generation == generation {
                unique_errors(
                    &mut borrowed.reader_image_errors,
                    "图片加载队列已满，已保留占位".into(),
                );
            }
        }
    }
}

fn apply_image_result(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    generation: u64,
    chapter_key: &str,
    image_id: &str,
    result: Result<xy_reader_app::DecodedImage, xy_reader_app::ImageAssetError>,
) {
    let error_message = {
        let mut borrowed = state.borrow_mut();
        if borrowed.reader_image_generation != generation
            || borrowed.reader_image_chapter.as_deref() != Some(chapter_key)
        {
            return;
        }
        match result {
            Ok(image) => {
                borrowed.reader_image_errors.clear();
                borrowed.reader_images.insert(
                    image_id.to_string(),
                    RgbaImageAsset {
                        width: image.width,
                        height: image.height,
                        rgba: image.rgba,
                        content_hash: image.content_hash,
                    },
                );
                let assets = borrowed.reader_images.clone();
                borrowed.reader_page_renderer.set_image_assets(assets);
                None
            }
            Err(error) => {
                let message = format!("部分图片加载失败：{}", error.user_message());
                unique_errors(&mut borrowed.reader_image_errors, message.clone());
                Some(message)
            }
        }
    };
    if let Some(message) = error_message {
        crate::bindings::reader::show_reader_notice(window, message);
    }
    let (scroll_active, snapshot, settings) = {
        let borrowed = state.borrow();
        (
            borrowed.reader_scroll_active,
            borrowed.host.reader().snapshot(),
            borrowed.host.settings().current().clone(),
        )
    };
    if scroll_active {
        crate::bindings::reader::render_scroll_from_state(state, window, false);
    } else {
        crate::bindings::reader::rebuild_reader_page(state, window, &snapshot, &settings);
    }
}

/// 仅供测试/诊断：当前会话已加载的图片数量与最近失败提示。
pub(crate) fn image_state_summary(state: &AppState) -> (usize, Vec<String>) {
    (state.reader_images.len(), state.reader_image_errors.clone())
}
