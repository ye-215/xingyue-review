//! 封面调度与展示面刷新（XY-PLAN-023 CHAIN-02）：从 `shelf_covers.rs` 拆出，
//! 只负责 Pending 调度、完成后回填内存与按当前路由刷新可见封面槽位，不触网重载整页。

use std::rc::Rc;

use crate::async_tasks::RequestGenerations;
use crate::navigation::Route;
use crate::*;

use super::shelf_covers::{prepare_cover_job, remove_cover_file, CoverEntry, CoverJobResult};

/// 把 Pending 封面提交到后台探测/下载；失败回填 Missing，避免永久占位与重复请求。
pub(crate) fn schedule_pending_covers(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let (keys, http, cache_dir) = {
        let mut borrowed = state.borrow_mut();
        if !borrowed.host.appearance().show_covers() {
            return;
        }
        RequestGenerations::next(&mut borrowed.generations.cover);
        let pending = borrowed.cover_cache.take_pending();
        (
            pending,
            borrowed.cover_http.clone(),
            borrowed.cover_cache_dir.clone(),
        )
    };
    for key in keys {
        let job_key = key.clone();
        let job_http = http.clone();
        let job_dir = cache_dir.clone();
        let spawned = state.borrow().tasks.spawn(
            move || prepare_cover_job(&job_http, &job_dir, &job_key),
            |result, state, window| finish_cover_probe(result, state, window),
        );
        if !spawned {
            finish_cover_probe(
                CoverJobResult {
                    key,
                    abs_path: None,
                    relative_path: None,
                    ok: false,
                    category: "task_unavailable",
                    fingerprint: None,
                },
                state,
                window,
            );
        }
    }
}

fn finish_cover_probe(
    result: CoverJobResult,
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    // 关闭显示封面后不保留结果，下次开启重新探测；不产生无意义解码。
    let show_covers = state.borrow().host.appearance().show_covers();
    if !show_covers {
        let mut borrowed = state.borrow_mut();
        borrowed.cover_cache.remove(&result.key);
        if let Some(versioned) = borrowed.cover_versions.remove(&result.key) {
            borrowed.cover_cache.remove(&versioned);
        }
        return;
    }
    let entry = if result.ok {
        match result.abs_path.as_deref().map(slint::Image::load_from_path) {
            Some(Ok(image)) => {
                if let Some(relative) = result.relative_path.as_deref() {
                    let size = result
                        .abs_path
                        .as_deref()
                        .and_then(|path| std::fs::metadata(path).ok())
                        .map(|meta| meta.len())
                        .unwrap_or(0);
                    let cache_key = format!("cover:{}", relative);
                    let borrowed = state.borrow();
                    // 元数据登记失败不阻塞封面显示；清理阶段仍会兜底删除缓存文件。
                    if let Err(error) = borrowed.host.record_image_cache(&cache_key, relative, size)
                    {
                        crate::log_warn!("[cover] record cache metadata failed: {error}");
                    }
                }
                if let Some(fingerprint) = result.fingerprint {
                    let versioned =
                        super::shelf_covers::cover_version_key(&result.key, fingerprint);
                    {
                        let mut borrowed = state.borrow_mut();
                        borrowed.cover_cache.remove(&result.key);
                        borrowed
                            .cover_versions
                            .insert(result.key.clone(), versioned.clone());
                        borrowed
                            .cover_cache
                            .insert(versioned, CoverEntry::Loaded(image));
                    }
                    // 先释放 RefCell 可变借用，再刷新展示面；避免返回表达式期间守卫仍存活导致二次借用 panic。
                    refresh_current_cover_surface(state, window);
                    return;
                }
                CoverEntry::Loaded(image)
            }
            _ => {
                if let Some(path) = result.abs_path.as_deref() {
                    remove_cover_file(path);
                }
                CoverEntry::Missing
            }
        }
    } else {
        if result.category.starts_with("network")
            || matches!(
                result.category,
                "timeout" | "connect_timeout" | "dns" | "tls" | "challenge" | "http_status"
            )
        {
            let mut state_ref = state.borrow_mut();
            state_ref.record_network_failure(
                "封面下载",
                result.key.split('/').nth(2).unwrap_or("远程封面"),
                result.category,
                0,
            );
        }
        CoverEntry::Missing
    };
    {
        let mut borrowed = state.borrow_mut();
        if !matches!(entry, CoverEntry::Loaded(_)) {
            if let Some(versioned) = borrowed.cover_versions.remove(&result.key) {
                borrowed.cover_cache.remove(&versioned);
            }
        }
        borrowed.cover_cache.insert(result.key, entry);
    }
    refresh_current_cover_surface(state, window);
}

/// 按当前路由刷新可见封面展示面：只重投影内存模型，不重新联网；
/// 新投影产生的 Pending 项继续交给后台队列处理。
pub(crate) fn refresh_current_cover_surface(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    let route = state.borrow().routes.current();
    match route {
        Route::Shelf => {
            let query = window.get_shelf_query().to_string();
            let items = {
                let mut borrowed = state.borrow_mut();
                shelf_items_with_query(&mut borrowed, &query).unwrap_or_default()
            };
            window.set_books(slint::ModelRc::new(slint::VecModel::from(items)));
        }
        Route::Discover | Route::ExploreBooks => {
            crate::bindings::explore::apply_explore_state(state, window);
        }
        Route::SubscriptionSources
        | Route::SubscriptionArticles
        | Route::SubscriptionResource
        | Route::SubscriptionStage => {
            crate::bindings::subscription::refresh_subscription_cover_surface(state, window);
        }
        _ => {}
    }
    // 搜索宽屏详情浮层与独立详情页共用 detail-cover-* 属性。
    if !window.get_detail_title().is_empty() {
        let mut borrowed = state.borrow_mut();
        crate::bindings::book_detail::project_detail_cover(&mut borrowed, window);
    }
    schedule_pending_covers(state, window);
}

/// 清理 Image 缓存成功后同步失效内存封面，避免当前页面继续显示旧图。
pub(crate) fn invalidate_cover_memory(
    state: &Rc<std::cell::RefCell<AppState>>,
    window: &ReaderSliceWindow,
) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.cover_cache.clear();
        borrowed.cover_versions.clear();
    }
    refresh_current_cover_surface(state, window);
}
