//! 书架封面后台探测与 UI 线程缓存（GAP-075）。
//!
//! Slint `Image` 只能在 UI 线程构造；本模块把文件存在/可读探测放到 AsyncTasks，
//! 仅对真实存在的本地封面做一次性缓存解码，刷新/筛选/分组回调不再逐本同步读盘。
//! 关闭「显示封面」时完全不读取封面文件；远程 URL 保持纸墨占位，不伪造封面。

use std::path::Path;

use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;

pub(crate) enum CoverEntry {
    Pending,
    Loading,
    Missing,
    Loaded(slint::Image),
}

fn local_cover_path(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return None;
    }
    let raw = trimmed.strip_prefix("file://").unwrap_or(trimmed);
    if raw.is_empty() {
        return None;
    }
    // 只解析出路径，不在 UI 线程做 is_file()/读盘（真实探测交给后台任务）。
    Some(raw.to_string())
}

/// 从缓存取封面：未缓存时只登记 Pending 并返回占位，不在这里读盘/解码。
pub(crate) fn cover_image(state: &mut AppState, url: &str, show_covers: bool) -> slint::Image {
    if !show_covers {
        return slint::Image::default();
    }
    let Some(path) = local_cover_path(url) else {
        return slint::Image::default();
    };
    match state.cover_cache.get(&path) {
        Some(CoverEntry::Loaded(image)) => image.clone(),
        Some(CoverEntry::Pending | CoverEntry::Loading | CoverEntry::Missing) => {
            slint::Image::default()
        }
        None => {
            state.cover_cache.insert(path, CoverEntry::Pending);
            slint::Image::default()
        }
    }
}

/// 把 Pending 封面提交到后台探测；全部失败时回填 Missing，避免永久占位。
pub(crate) fn schedule_pending_covers(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let paths: Vec<String> = {
        let mut borrowed = state.borrow_mut();
        if !borrowed.host.appearance().show_covers() {
            return;
        }
        RequestGenerations::next(&mut borrowed.generations.cover);
        let mut pending = Vec::new();
        for (path, entry) in borrowed.cover_cache.iter_mut() {
            if matches!(entry, CoverEntry::Pending) {
                *entry = CoverEntry::Loading;
                pending.push(path.clone());
            }
        }
        pending
    };
    for path in paths {
        let probe = path.clone();
        let spawned = state.borrow().tasks.spawn(
            move || {
                let ok = std::fs::metadata(&probe)
                    .map(|meta| meta.is_file() && meta.len() > 0)
                    .unwrap_or(false);
                (probe, ok)
            },
            |(path, ok), state, window| finish_cover_probe(path, ok, state, window),
        );
        if !spawned {
            finish_cover_probe(path, false, state, window);
        }
    }
}

fn finish_cover_probe(
    path: String,
    ok: bool,
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    // 关闭显示封面后不保留结果，下次开启重新探测；不产生无意义解码。
    let show_covers = state.borrow().host.appearance().show_covers();
    let entry = if !show_covers {
        state.borrow_mut().cover_cache.remove(&path);
        return;
    } else if ok {
        match slint::Image::load_from_path(Path::new(&path)) {
            Ok(image) => CoverEntry::Loaded(image),
            Err(_) => CoverEntry::Missing,
        }
    } else {
        CoverEntry::Missing
    };
    state.borrow_mut().cover_cache.insert(path, entry);
    if state.borrow().routes.current() != Route::Shelf {
        return;
    }
    let query = window.get_shelf_query().to_string();
    let items = {
        let mut borrowed = state.borrow_mut();
        shelf_items_with_query(&mut borrowed, &query).unwrap_or_default()
    };
    window.set_books(slint::ModelRc::new(slint::VecModel::from(items)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_and_empty_urls_have_no_local_cover_path() {
        assert!(local_cover_path("https://example.test/cover.jpg").is_none());
        assert!(local_cover_path("http://example.test/cover.jpg").is_none());
        assert!(local_cover_path("  ").is_none());
        assert_eq!(
            local_cover_path("file:///tmp/book.png").as_deref(),
            Some("/tmp/book.png")
        );
    }
}
