//! 订阅文章正文图片（LINUX-005d Phase 2）：后台下载/解码、代次取消、会话缓存与舞台块投影。

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use slint::{ModelRc, SharedPixelBuffer, VecModel};
use xy_reader_app::{
    ArticleImageRef, ImageAssetError, ImageAssetPort, ImageAssetRequest, SourceCancel,
    SubscriptionReaderState,
};

use crate::app_state::AppState;
use crate::{ArticleStageBlock, ReaderSliceWindow};

pub(crate) struct LoadedSubscriptionImage {
    image: slint::Image,
    aspect: f32,
}

pub(crate) struct SubscriptionImageState {
    generation: u64,
    cancel: SourceCancel,
    article_id: Option<String>,
    loaded: HashMap<String, LoadedSubscriptionImage>,
    errors: HashMap<String, String>,
}

impl Default for SubscriptionImageState {
    fn default() -> Self {
        Self {
            generation: 0,
            cancel: SourceCancel::new(),
            article_id: None,
            loaded: HashMap::new(),
            errors: HashMap::new(),
        }
    }
}

pub(crate) fn empty_blocks() -> ModelRc<ArticleStageBlock> {
    ModelRc::new(VecModel::from(Vec::<ArticleStageBlock>::new()))
}

pub(crate) fn reset_subscription_images(state: &Rc<RefCell<AppState>>, window: &ReaderSliceWindow) {
    {
        let mut borrowed = state.borrow_mut();
        cancel_and_clear(&mut borrowed.sub_images);
    }
    super::sub_ui(window).set_sub_reader_blocks(empty_blocks());
}

fn cancel_and_clear(images: &mut SubscriptionImageState) {
    images.cancel.cancel();
    images.cancel = SourceCancel::new();
    images.generation = images.generation.wrapping_add(1);
    images.article_id = None;
    images.loaded.clear();
    images.errors.clear();
}

/// 为当前 ArticleReady 视图启动图片加载；同一文章/翻页不重复请求。
pub(crate) fn ensure_subscription_images(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let view = {
        let borrowed = state.borrow();
        match borrowed.host.subscription().reader_state() {
            SubscriptionReaderState::ArticleReady(view) => view.clone(),
            _ => return,
        }
    };
    let article_id = view.article.id.clone();
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.sub_images.article_id.as_deref() == Some(article_id.as_str()) {
            return;
        }
        cancel_and_clear(&mut borrowed.sub_images);
        borrowed.sub_images.article_id = Some(article_id.clone());
    }
    if view.content_images.is_empty() {
        return;
    }
    let (generation, cancel, port) = {
        let borrowed = state.borrow();
        (
            borrowed.sub_images.generation,
            borrowed.sub_images.cancel.clone(),
            borrowed.image_assets.clone(),
        )
    };
    let mut spawn_failed = false;
    let mut requested: HashSet<String> = HashSet::new();
    for image in view.content_images.clone() {
        if !requested.insert(image.id.clone()) {
            continue;
        }
        let port: Arc<dyn ImageAssetPort> = port.clone();
        let cancel = cancel.clone();
        let article_key = article_id.clone();
        let image_id = image.id.clone();
        let request = ImageAssetRequest {
            url: image.url,
            referer: view.article.link.clone(),
            headers: Vec::new(),
            decode_kind: image.decode_kind,
        };
        let spawned = state.borrow().tasks.spawn(
            move || port.load_image(&request, &cancel),
            move |result, state, window| {
                apply_image_result(state, window, generation, &article_key, &image_id, result);
            },
        );
        if !spawned {
            spawn_failed = true;
            state
                .borrow_mut()
                .sub_images
                .errors
                .insert(image.id, "图片加载队列已满，已保留占位".into());
        }
    }
    if spawn_failed {
        super::subscription_reader::apply_subscription_reader(state, window);
    }
}

fn apply_image_result(
    state: &Rc<RefCell<AppState>>,
    window: &ReaderSliceWindow,
    generation: u64,
    article_key: &str,
    image_id: &str,
    result: Result<xy_reader_app::DecodedImage, ImageAssetError>,
) {
    if !is_current(state, generation, article_key) {
        return;
    }
    match result {
        Ok(image) => {
            let expected = (image.width as usize)
                .saturating_mul(image.height as usize)
                .saturating_mul(4);
            if image.width == 0 || image.height == 0 || image.rgba.len() != expected {
                record_error(
                    state,
                    generation,
                    article_key,
                    image_id,
                    "图片解码失败：像素数据异常",
                );
            } else {
                let buffer = SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                    &image.rgba,
                    image.width,
                    image.height,
                );
                let loaded = LoadedSubscriptionImage {
                    image: slint::Image::from_rgba8(buffer),
                    aspect: image.height as f32 / image.width as f32,
                };
                let mut borrowed = state.borrow_mut();
                if borrowed.sub_images.generation != generation
                    || borrowed.sub_images.article_id.as_deref() != Some(article_key)
                {
                    return;
                }
                borrowed.sub_images.errors.remove(image_id);
                borrowed
                    .sub_images
                    .loaded
                    .insert(image_id.to_string(), loaded);
            }
        }
        Err(ImageAssetError::Cancelled) => return,
        Err(error) => {
            record_error(
                state,
                generation,
                article_key,
                image_id,
                &error.user_message(),
            );
        }
    }
    super::subscription_reader::apply_subscription_reader(state, window);
}

fn is_current(state: &Rc<RefCell<AppState>>, generation: u64, article_key: &str) -> bool {
    let borrowed = state.borrow();
    borrowed.sub_images.generation == generation
        && borrowed.sub_images.article_id.as_deref() == Some(article_key)
}

fn record_error(
    state: &Rc<RefCell<AppState>>,
    generation: u64,
    article_key: &str,
    image_id: &str,
    message: &str,
) {
    let mut borrowed = state.borrow_mut();
    if borrowed.sub_images.generation != generation
        || borrowed.sub_images.article_id.as_deref() != Some(article_key)
    {
        return;
    }
    borrowed.sub_images.loaded.remove(image_id);
    borrowed
        .sub_images
        .errors
        .insert(image_id.to_string(), message.to_string());
}

/// 将当前页文本按图片占位切成文本/图片块；跨页占位只在本页裁掉片段，图片在起始页展示。
pub(crate) fn build_stage_blocks(
    images_state: &SubscriptionImageState,
    page_text: &str,
    page_start: usize,
    page_end: usize,
    images: &[ArticleImageRef],
) -> ModelRc<ArticleStageBlock> {
    let chars: Vec<char> = page_text.chars().collect();
    let page_len = chars.len();
    let page_start = page_start.min(page_end);
    let page_end = page_end.max(page_start);
    let mut sorted: Vec<&ArticleImageRef> = images
        .iter()
        .filter(|image| image.placeholder_chars > 0)
        .collect();
    sorted.sort_by_key(|image| image.char_offset);
    let mut blocks: Vec<ArticleStageBlock> = Vec::new();
    let mut text = String::new();
    let mut cursor = page_start;
    for image in sorted {
        let image_start = image.char_offset;
        let image_end = image_start.saturating_add(image.placeholder_chars);
        if image_end <= page_start || image_start >= page_end {
            continue;
        }
        let overlap_start = image_start.max(page_start);
        let overlap_end = image_end.min(page_end);
        let from = cursor.saturating_sub(page_start).min(page_len);
        let to = overlap_start.saturating_sub(page_start).min(page_len);
        if to > from {
            text.extend(&chars[from..to]);
        }
        if image_start >= page_start {
            push_text_block(&mut blocks, &mut text);
            blocks.push(image_block(images_state, image));
        }
        cursor = overlap_end.max(cursor);
    }
    let from = cursor.saturating_sub(page_start).min(page_len);
    if page_len > from {
        text.extend(&chars[from..page_len]);
    }
    push_text_block(&mut blocks, &mut text);
    if blocks.is_empty() && !page_text.is_empty() {
        blocks.push(text_block(page_text));
    }
    ModelRc::new(VecModel::from(blocks))
}

fn push_text_block(blocks: &mut Vec<ArticleStageBlock>, text: &mut String) {
    if text.is_empty() {
        return;
    }
    blocks.push(text_block(text));
    text.clear();
}

fn text_block(text: &str) -> ArticleStageBlock {
    ArticleStageBlock {
        kind: "text".into(),
        text: text.into(),
        has_image: false,
        image: slint::Image::default(),
        aspect: 0.0,
    }
}

fn image_block(
    images_state: &SubscriptionImageState,
    image: &ArticleImageRef,
) -> ArticleStageBlock {
    let label = if image.alt.trim().is_empty() {
        "[图片]".to_string()
    } else {
        format!("[图片：{}]", image.alt)
    };
    if let Some(loaded) = images_state.loaded.get(&image.id) {
        return ArticleStageBlock {
            kind: "image".into(),
            text: label.into(),
            has_image: true,
            image: loaded.image.clone(),
            aspect: loaded.aspect,
        };
    }
    let status = images_state
        .errors
        .get(&image.id)
        .map(|error| format!("{label}\n{error}"))
        .unwrap_or_else(|| format!("{label}\n图片加载中…"));
    ArticleStageBlock {
        kind: "image".into(),
        text: status.into(),
        has_image: false,
        image: slint::Image::default(),
        aspect: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    fn image_ref(index: usize, offset: usize, placeholder_chars: usize) -> ArticleImageRef {
        ArticleImageRef {
            id: format!("article-image-{index}"),
            url: format!("https://example.test/{index}.png"),
            alt: format!("图{index}"),
            char_offset: offset,
            placeholder_chars,
            decode_kind: String::new(),
        }
    }

    #[test]
    fn page_blocks_split_text_and_keep_image_order() {
        let state = SubscriptionImageState::default();
        let text = "前文[图片：图0]后文[图片：图1]尾文";
        let images = vec![
            image_ref(0, 2, "[图片：图0]".chars().count()),
            image_ref(1, 11, "[图片：图1]".chars().count()),
        ];
        let blocks = build_stage_blocks(&state, text, 0, text.chars().count(), &images);
        let items: Vec<ArticleStageBlock> = blocks.iter().collect();
        assert_eq!(items.len(), 5);
        assert_eq!(items[0].kind, "text");
        assert_eq!(items[0].text, "前文");
        assert_eq!(items[1].kind, "image");
        assert!(!items[1].has_image);
        assert_eq!(items[2].text, "后文");
        assert_eq!(items[3].kind, "image");
        assert_eq!(items[4].kind, "text");
        assert_eq!(items[4].text, "尾文");
    }

    #[test]
    fn cross_page_placeholder_is_removed_without_showing_image() {
        let state = SubscriptionImageState::default();
        let full = "第一页[图片：图0]第二页";
        let images = vec![image_ref(0, 3, "[图片：图0]".chars().count())];
        let page_start = 6;
        let page_text: String = full.chars().skip(page_start).collect();
        let blocks = build_stage_blocks(
            &state,
            &page_text,
            page_start,
            full.chars().count(),
            &images,
        );
        let items: Vec<ArticleStageBlock> = blocks.iter().collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, "text");
        assert_eq!(items[0].text, "第二页");
    }
}
